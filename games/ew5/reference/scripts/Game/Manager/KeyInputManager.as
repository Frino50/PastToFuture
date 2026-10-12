package Game.Manager
{
   import Game.Manager.KeyControl.*;
   import flash.events.Event;
   import flash.events.KeyboardEvent;
   
   public class KeyInputManager
   {
      
      private var stageRoot:*;
      
      private var key_press:*;
      
      private var key_press2:*;
      
      private var key_hold:*;
      
      public function KeyInputManager(param1:*)
      {
         super();
         this.stageRoot = param1;
         this.key_press = new KeyFlag();
         this.key_hold = new KeyFlag();
         this.key_press2 = new KeyFlag();
         this.stageRoot.addEventListener(KeyboardEvent.KEY_DOWN,this.keyPressed,false,0,true);
         this.stageRoot.addEventListener(KeyboardEvent.KEY_UP,this.keyReleased,false,0,true);
         this.stageRoot.addEventListener(Event.DEACTIVATE,this.deactiveHandle,false,0,true);
         this.stageRoot.addEventListener(Event.ENTER_FRAME,this.keyFocus,false,0,true);
      }
      
      public function refreshKey() : *
      {
         this.key_press2.refreshKey();
         this.key_press.refreshKey();
         this.key_hold.refreshKey();
      }
      
      public function getKeyPress() : Object
      {
         if(this.key_press)
         {
            return this.key_press;
         }
         return null;
      }
      
      public function getKeyPress2() : Object
      {
         if(this.key_press2)
         {
            return this.key_press2;
         }
         return null;
      }
      
      public function getKeyHold() : Object
      {
         if(this.key_hold)
         {
            return this.key_hold;
         }
         return null;
      }
      
      private function keyPressed(param1:KeyboardEvent) : void
      {
         if(this.key_press.getKeyFlag(param1.keyCode) == this.key_hold.getKeyFlag(param1.keyCode))
         {
            this.key_press.setKeyFlag(param1.keyCode,true);
         }
         else
         {
            this.key_press.setKeyFlag(param1.keyCode,false);
         }
         this.key_press2.setKeyFlag(param1.keyCode,true);
         this.key_hold.setKeyFlag(param1.keyCode,true);
         this.stageRoot.addEventListener(Event.ENTER_FRAME,this.keyPressHandle,false,0,true);
      }
      
      private function keyReleased(param1:KeyboardEvent) : *
      {
         this.key_hold.setKeyFlag(param1.keyCode,false);
      }
      
      private function keyPressHandle(param1:Event) : void
      {
         this.key_press.refreshKey();
         this.key_press2.refreshKey();
         this.stageRoot.removeEventListener(Event.ENTER_FRAME,this.keyPressHandle);
      }
      
      private function deactiveHandle(param1:Event) : void
      {
         this.refreshKey();
         trace(" deactive !! ");
      }
      
      private function keyFocus(param1:Event) : void
      {
         this.stageRoot.stage.focus = this.stageRoot;
      }
   }
}

