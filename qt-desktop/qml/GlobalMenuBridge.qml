// SPDX-License-Identifier: AGPL-3.0-only
import QtQuick
import Qt.labs.platform as Native

Item {
    id: bridge
    property var localBar
    property var hostWindow
    property bool mirrored:false
    Native.MenuBar {id:nativeBar;window:bridge.hostWindow}
    Component {
        id:menuComponent
        Native.Menu {
            property var sourceMenu
            title:sourceMenu?sourceMenu.title:""
            enabled:sourceMenu?sourceMenu.enabled:true
        }
    }
    Component {
        id:itemComponent
        Native.MenuItem {
            property var sourceAction
            text:sourceAction?sourceAction.text:""
            enabled:sourceAction?sourceAction.enabled:false
            checkable:sourceAction?sourceAction.checkable:false
            checked:sourceAction?sourceAction.checked:false
            // Shortcuts remain registered on the original Qt Quick Action.
            onTriggered:if(sourceAction&&sourceAction.enabled)sourceAction.trigger()
        }
    }
    Component {id:separatorComponent;Native.MenuSeparator{}}
    // Attach each parent to the native menu bar before adding descendants.
    // Qt creates the platform-specific menu handle from its containing menu.
    // Creating a standalone submenu first can mix widget and D-Bus handles.
    function appendMenu(source,parentObject){
        let m=menuComponent.createObject(parentObject,{sourceMenu:source})
        parentObject.addMenu(m)
        for(let j=0;j<source.count;j++){
            const i=source.itemAt(j)
            if(!i)continue
            if(i.subMenu)appendMenu(i.subMenu,m)
            else if(i.action)m.addItem(itemComponent.createObject(m,{sourceAction:i.action}))
            else m.addItem(separatorComponent.createObject(m))
        }
    }
    function initialize(){
        if(!localBar||!hostWindow||mirrored)return
        for(let i=0;i<localBar.count;i++)appendMenu(localBar.menuAt(i),nativeBar)
        mirrored=true
    }
}
